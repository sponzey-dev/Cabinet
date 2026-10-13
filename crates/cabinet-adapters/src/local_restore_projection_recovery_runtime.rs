//! Startup restore repair participates in the same-root asset mutation authority.
//!
//! Journal scans are discovery only: each operation is reloaded under Root→Doc leases.
//! Complete physical and version/preimage references authorize the effect scope even when
//! projections are partially applied. Missing required bytes or uncertain authority defer
//! without canonical writes. Current catalog absence never authorizes journal resurrection.
//! Production derived handoff borrows these leases; the bounded output is not a full audit.

use std::path::PathBuf;

use cabinet_domain::asset::AssetId;
use cabinet_domain::document::{DocumentBodyPolicy, DocumentId, DocumentTitle};
use cabinet_domain::document_revision::{
    DocumentExpectedCurrentVersion, DocumentMutationKind, DocumentOperationId,
};
use cabinet_domain::version::AttachmentSnapshotState;
use cabinet_domain::version::VersionId;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_attachment_projection::{
    CurrentDocumentAttachmentProjectionOutcome, CurrentDocumentAttachmentProjectionRequest,
    CurrentDocumentAttachmentProjectionWriter,
};
use cabinet_ports::current_document_revision_projection::{
    CurrentDocumentRevisionProjection, CurrentDocumentRevisionProjectionError,
    CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionWriter,
};
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_ports::document_repository::DocumentRepository;
use cabinet_ports::document_revision_commit::{
    DocumentOperationJournalPort, DocumentOperationJournalRecord, DocumentOperationJournalState,
    DocumentRevisionCommitResult,
};
use cabinet_ports::version_preparation::VersionPreparationPort;
use cabinet_ports::version_publication::VersionPublicationPort;
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};

use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::local_asset_availability_resolver::LocalAssetAvailabilityResolver;
use crate::local_workspace_mutation_claim::LocalWorkspaceMutationClaim;
use cabinet_usecases::restore_target_asset_preflight::{
    RestoreTargetAssetPreflightInput, RestoreTargetAssetPreflightOutcome,
    RestoreTargetAssetPreflightUsecase,
};
use cabinet_usecases::workspace_asset_mutation_guard::{
    AcquireWorkspaceAssetMutationGuardUsecase, WorkspaceAssetMutationGuard,
    WorkspaceAssetMutationScope,
};

use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_JOURNAL_ROOT, LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_attachment_projection::LocalCurrentDocumentAttachmentProjection;
use crate::local_current_document_revision_projection::{
    LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT, LocalCurrentDocumentRevisionProjectionWriter,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_document_mutation_lock::LocalDocumentMutationLock;
use crate::local_document_operation_journal::{
    LocalClaimedRestoreCandidate, LocalDocumentOperationJournal, LocalRecoverableRestoreCandidate,
    LocalRestoreCandidateScanError,
};
use crate::local_document_repository::LocalDocumentRepository;
use crate::local_restore_attachment_preimage::LocalRestoreAttachmentPreimageStore;
use crate::local_version_store::LocalVersionStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveredRestoreProjection {
    workspace_id: WorkspaceId,
    document_id: DocumentId,
    version_id: VersionId,
}

impl RecoveredRestoreProjection {
    pub const fn workspace_id(&self) -> &WorkspaceId {
        &self.workspace_id
    }

    pub const fn document_id(&self) -> &DocumentId {
        &self.document_id
    }

    pub const fn version_id(&self) -> &VersionId {
        &self.version_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalRestoreProjectionRecoveryOutput {
    recovered: Vec<RecoveredRestoreProjection>,
    repaired_previous: Vec<RecoveredRestoreProjection>,
    skipped_stale_count: usize,
    deferred_count: usize,
}

impl LocalRestoreProjectionRecoveryOutput {
    pub fn recovered(&self) -> &[RecoveredRestoreProjection] {
        &self.recovered
    }

    /// Previous-current identities whose failed restore may have partially changed derived projections.
    pub fn repaired_previous(&self) -> &[RecoveredRestoreProjection] {
        &self.repaired_previous
    }

    pub const fn skipped_stale_count(&self) -> usize {
        self.skipped_stale_count
    }

    /// Unresolved items in this bounded discovery batch. Uncertain authority never means
    /// success or an empty reference set; a later startup can retry these operations.
    pub const fn deferred_count(&self) -> usize {
        self.deferred_count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRestoreProjectionRecoveryError {
    InvalidPolicy,
    StorageUnavailable,
    CorruptedData,
    RecoveryRequired,
}

pub struct LocalRestoreProjectionRecoveryRuntime {
    app_data_root: PathBuf,
    journal: LocalDocumentOperationJournal,
    versions: LocalVersionStore,
    pointer: LocalCurrentDocumentVersionPointer,
    documents: LocalDocumentRepository,
    attachments: LocalCurrentDocumentAttachmentProjection,
    attachment_preimages: LocalRestoreAttachmentPreimageStore,
    projection: LocalCurrentDocumentRevisionProjectionWriter,
    mutation_lock: LocalDocumentMutationLock,
}

impl LocalRestoreProjectionRecoveryRuntime {
    pub fn new(app_data_root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        let mutation_lock = LocalDocumentMutationLock::new(app_data_root.clone());
        Self {
            app_data_root: app_data_root.clone(),
            journal: LocalDocumentOperationJournal::new(
                app_data_root.join(LOCAL_DOCUMENT_JOURNAL_ROOT),
            ),
            versions: LocalVersionStore::with_body_policy(
                app_data_root.join(LOCAL_DOCUMENT_VERSION_ROOT),
                body_policy,
            ),
            pointer: LocalCurrentDocumentVersionPointer::new(
                app_data_root.join(LOCAL_DOCUMENT_POINTER_ROOT),
            ),
            documents: LocalDocumentRepository::with_body_policy(
                app_data_root.join(LOCAL_CURRENT_DOCUMENT_PROJECTION_ROOT),
                body_policy,
            ),
            attachments: LocalCurrentDocumentAttachmentProjection::new(app_data_root.clone()),
            attachment_preimages: LocalRestoreAttachmentPreimageStore::new(app_data_root.clone()),
            projection: LocalCurrentDocumentRevisionProjectionWriter::new(
                app_data_root,
                body_policy,
            ),
            mutation_lock,
        }
    }

    /// Uses bounded discovery, then reloads each operation under Root→Doc authority.
    /// Busy/unknown/reserved scopes are left untouched for later recovery. This storage-only
    /// entry has no derived handoff; production composition uses `recover_with_handoff`.
    pub fn recover(
        &mut self,
        limit: usize,
    ) -> Result<LocalRestoreProjectionRecoveryOutput, LocalRestoreProjectionRecoveryError> {
        self.recover_with_handoff(limit, |_, _| Ok(()))
    }

    /// The callback executes before either lease is released. It must borrow this authority,
    /// not acquire a nested workspace claim; failure withholds the recovered result.
    /// Deferred counts describe only this discovery batch, not workspace-wide completion.
    pub fn recover_with_handoff(
        &mut self,
        limit: usize,
        mut handoff: impl FnMut(
            &RecoveredRestoreProjection,
            &WorkspaceAssetMutationGuard<'_>,
        ) -> Result<(), LocalRestoreProjectionRecoveryError>,
    ) -> Result<LocalRestoreProjectionRecoveryOutput, LocalRestoreProjectionRecoveryError> {
        if self.app_data_root.as_os_str().is_empty() || limit == 0 {
            return Err(LocalRestoreProjectionRecoveryError::InvalidPolicy);
        }
        let claims = LocalWorkspaceMutationClaim::new(self.app_data_root.clone());
        let mut deferred_count = 0;
        let mut claimed_after = None;
        let mut claimed_budget = 0;
        while claimed_budget < limit {
            let candidates = self.journal
                .list_claimed_restore_candidates_after(limit, claimed_after.as_ref())
                .map_err(map_scan_error)?;
            if candidates.is_empty() {
                break;
            }
            for candidate in candidates {
                if claimed_budget == limit {
                    break;
                }
                claimed_after = Some(candidate.operation_id().clone());
                // Missing/unknown prepared records and Busy candidates consume
                // budget. Only exact prepared+leased pointer staleness releases it.
                claimed_budget += 1;
                let lease = match self.acquire_recovery_claim(&claims, candidate.workspace_id()) {
                    Ok(lease) => lease,
                    Err(_) => {
                        deferred_count += 1;
                        continue;
                    }
                };
                let Ok(Some(_document_guard)) = self
                    .mutation_lock
                    .try_acquire(candidate.workspace_id(), candidate.document_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                let Some(live) = self.reload_candidate(
                    candidate.operation_id(),
                    candidate.workspace_id(),
                    candidate.document_id(),
                    DocumentOperationJournalState::Claimed,
                )?
                else {
                    continue;
                };
                if live.identity().expected_current()
                    != &DocumentExpectedCurrentVersion::MustMatch(
                        candidate.previous_version_id().clone(),
                    )
                    || live.result().is_some()
                {
                    deferred_count += 1;
                    continue;
                }
                let Ok(Some(prepared)) = self
                    .versions
                    .load_prepared(candidate.workspace_id(), candidate.operation_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                if prepared.record().document_id() != candidate.document_id()
                    || prepared.record().entry().revision_number().is_none()
                {
                    return Err(LocalRestoreProjectionRecoveryError::CorruptedData);
                }
                let current = self.pointer
                    .load_current_version(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
                if current.as_ref() != Some(prepared.record().version_id())
                    && current.as_ref() != Some(candidate.previous_version_id())
                {
                    claimed_budget -= 1;
                    continue;
                }
                if !self.authorize_restore_scope(&lease, &live, prepared.record()) {
                    deferred_count += 1;
                    continue;
                }
                self.repair_claimed_restore(&candidate)?;
            }
        }
        let mut repaired_previous = Vec::new();
        let mut pending_after = None;
        let mut pending_budget = 0;
        while pending_budget < limit {
            let candidates = self.journal
                .list_recoverable_restore_candidates_after(limit, pending_after.as_ref())
                .map_err(map_scan_error)?;
            if candidates.is_empty() {
                break;
            }
            for candidate in candidates {
                if pending_budget == limit {
                    break;
                }
                pending_after = Some(candidate.operation_id().clone());
                // Unknown or Busy candidates consume budget; only exact pointer
                // staleness under Root→Doc releases credit for the next page.
                pending_budget += 1;
                let lease = match self.acquire_recovery_claim(&claims, candidate.workspace_id()) {
                    Ok(lease) => lease,
                    Err(_) => {
                        deferred_count += 1;
                        continue;
                    }
                };
                let Ok(Some(_document_guard)) = self
                    .mutation_lock
                    .try_acquire(candidate.workspace_id(), candidate.document_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                let Some(live) = self.reload_candidate(
                    candidate.operation_id(),
                    candidate.workspace_id(),
                    candidate.document_id(),
                    DocumentOperationJournalState::RecoveryRequired,
                )?
                else {
                    continue;
                };
                if live.identity().expected_current()
                    != &DocumentExpectedCurrentVersion::MustMatch(
                        candidate.previous_version_id().clone(),
                    )
                    || live.result()
                        != Some(&DocumentRevisionCommitResult::new(
                            candidate.version_id().clone(),
                            candidate.revision_number(),
                        ))
                {
                    deferred_count += 1;
                    continue;
                }
                let current = self.pointer
                    .load_current_version(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
                if current.as_ref() != Some(candidate.version_id())
                    && current.as_ref() != Some(candidate.previous_version_id())
                {
                    pending_budget -= 1;
                    continue;
                }
                let Ok(Some(record)) = self.versions.get_committed_version_record(
                    candidate.workspace_id(),
                    candidate.document_id(),
                    candidate.version_id(),
                ) else {
                    deferred_count += 1;
                    continue;
                };
                if !self.authorize_restore_scope(&lease, &live, &record) {
                    deferred_count += 1;
                    continue;
                }
                if let Some(repaired) = self.repair_pending_restore(&candidate)? {
                    handoff(&repaired, &lease)?;
                    repaired_previous.push(repaired);
                }
            }
        }
        let mut recovered = Vec::new();
        let mut skipped_stale_count = 0;
        let mut after = None;
        let mut committed_budget = 0;
        while committed_budget < limit {
            let candidates = self
                .journal
                .list_committed_restore_candidates_after(limit, after.as_ref())
                .map_err(map_scan_error)?;
            if candidates.is_empty() {
                break;
            }
            for candidate in candidates {
                if committed_budget == limit {
                    break;
                }
                after = Some(candidate.operation_id().clone());
                // Busy, unknown and current candidates consume the existing limit.
                // Only exact leased-authoritative stale records release this credit.
                committed_budget += 1;
                let lease = match self.acquire_recovery_claim(&claims, candidate.workspace_id()) {
                    Ok(lease) => lease,
                    Err(_) => {
                        deferred_count += 1;
                        continue;
                    }
                };
                let Ok(Some(_document_guard)) = self
                    .mutation_lock
                    .try_acquire(candidate.workspace_id(), candidate.document_id())
                else {
                    deferred_count += 1;
                    continue;
                };
                let Some(live) = self.reload_candidate(
                    candidate.operation_id(),
                    candidate.workspace_id(),
                    candidate.document_id(),
                    DocumentOperationJournalState::Committed,
                )?
                else {
                    continue;
                };
                if live.result().map(|result| result.version_id()) != Some(candidate.version_id()) {
                    deferred_count += 1;
                    continue;
                }
                let current = self
                    .pointer
                    .load_current_version(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
                if current.as_ref() != Some(candidate.version_id()) {
                    skipped_stale_count += 1;
                    committed_budget -= 1;
                    continue;
                }
                // Current catalog absence is deletion authority, never permission to recreate
                // a document from an old journal/version pointer.
                let Some(document) = self
                    .documents
                    .get_current_by_id(candidate.workspace_id(), candidate.document_id())
                    .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?
                else {
                    skipped_stale_count += 1;
                    committed_budget -= 1;
                    continue;
                };
                let record = self
                    .versions
                    .get_committed_version_record(
                        candidate.workspace_id(),
                        candidate.document_id(),
                        candidate.version_id(),
                    )
                    .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?
                    .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
                if record.entry().revision_number()
                    != live.result().map(|result| result.revision_number())
                    || !self.authorize_restore_scope(&lease, &live, &record)
                {
                    deferred_count += 1;
                    continue;
                }
                let path = document.path().as_str().to_string();
                ProjectCurrentDocumentAttachmentsUsecase::new()
                    .execute(
                        ProjectCurrentDocumentAttachmentsInput::new(
                            candidate.workspace_id().as_str(),
                            candidate.document_id().as_str(),
                            record.clone(),
                        ),
                        &mut self.attachments,
                    )
                    .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
                ProjectCurrentDocumentRevisionUsecase::new()
                    .execute(
                        ProjectCurrentDocumentRevisionInput::new(
                            candidate.workspace_id().as_str(),
                            &path,
                            record,
                        ),
                        &mut self.projection,
                    )
                    .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
                let result = RecoveredRestoreProjection {
                    workspace_id: candidate.workspace_id().clone(),
                    document_id: candidate.document_id().clone(),
                    version_id: candidate.version_id().clone(),
                };
                handoff(&result, &lease)?;
                recovered.push(result);
            }
        }
        Ok(LocalRestoreProjectionRecoveryOutput {
            recovered,
            repaired_previous,
            skipped_stale_count,
            deferred_count,
        })
    }

    fn acquire_recovery_claim<'a>(
        &self,
        claims: &'a LocalWorkspaceMutationClaim,
        workspace: &WorkspaceId,
    ) -> Result<WorkspaceAssetMutationGuard<'a>, LocalRestoreProjectionRecoveryError> {
        AcquireWorkspaceAssetMutationGuardUsecase::new()
            .execute(
                workspace,
                WorkspaceAssetMutationScope::Targets(&[]),
                claims,
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)
    }

    fn reload_candidate(
        &self,
        operation: &DocumentOperationId,
        workspace: &WorkspaceId,
        document: &DocumentId,
        state: DocumentOperationJournalState,
    ) -> Result<Option<DocumentOperationJournalRecord>, LocalRestoreProjectionRecoveryError> {
        let live = self
            .journal
            .load_operation(operation)
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        Ok(live.filter(|record| {
            record.state() == state
                && record.identity().kind() == DocumentMutationKind::Restore
                && record.identity().workspace_id() == workspace
                && record.identity().document_id() == document
                && record.identity().operation_id() == operation
        }))
    }

    // Failure is uncertainty, not an empty scope. Version snapshots and the operation-bound
    // legacy preimage define old/new refs even when current projection is partially applied.
    fn authorize_restore_scope(
        &self,
        lease: &WorkspaceAssetMutationGuard<'_>,
        operation: &DocumentOperationJournalRecord,
        target: &cabinet_ports::version_store::VersionRecord,
    ) -> bool {
        let identity = operation.identity();
        let workspace = identity.workspace_id();
        let document = identity.document_id();
        if lease.workspace_id() != workspace || target.document_id() != document {
            return false;
        }
        let Some(target_refs) = target.snapshot().attachment_state().references() else {
            return false;
        };
        let DocumentExpectedCurrentVersion::MustMatch(previous_id) = identity.expected_current()
        else {
            return false;
        };
        let Ok(Some(previous)) =
            self.versions
                .get_committed_version_record(workspace, document, previous_id)
        else {
            return false;
        };
        let previous_refs = match previous.snapshot().attachment_state().references() {
            Some(refs) => refs.to_vec(),
            None => {
                let Ok(Some(refs)) = self.attachment_preimages.load_references(
                    identity.operation_id(),
                    workspace,
                    document,
                    previous_id,
                ) else {
                    return false;
                };
                refs
            }
        };
        let Ok(associations) = DurableAssetAssociationCatalog::new(self.app_data_root.clone())
            .list_workspace_associations_complete(workspace, 50_000)
        else {
            return false;
        };
        let mut targets: Vec<AssetId> = associations
            .into_iter()
            .filter(|association| association.document_id() == document)
            .map(|association| association.asset_id().clone())
            .collect();
        targets.extend(
            target_refs
                .iter()
                .chain(previous_refs.iter())
                .map(|reference| reference.asset_id().clone()),
        );
        targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        targets.dedup();
        if lease
            .authorize_scope(
                WorkspaceAssetMutationScope::Targets(&targets),
                &DurableAssetOriginalDeletionOperationRepository::new(self.app_data_root.clone()),
            )
            .is_err()
        {
            return false;
        }
        let Ok(previous_state) = AttachmentSnapshotState::known(previous_refs) else {
            return false;
        };
        let target_state = target.snapshot().attachment_state().clone();
        match operation.state() {
            DocumentOperationJournalState::Committed => {
                self.restore_assets_available(workspace, target_state)
            }
            DocumentOperationJournalState::RecoveryRequired => {
                self.restore_assets_available(workspace, previous_state)
            }
            DocumentOperationJournalState::Claimed => {
                self.restore_assets_available(workspace, target_state)
                    && self.restore_assets_available(workspace, previous_state)
            }
            _ => false,
        }
    }

    // Check only refs required by this effect: committed replay uses the target, pending
    // compensation uses the previous snapshot. Old refs removed by replay need no bytes.
    // BlockedMissingAssets/unknown are deferred before publication/projection/pointer writes.
    fn restore_assets_available(
        &self,
        workspace: &WorkspaceId,
        state: AttachmentSnapshotState,
    ) -> bool {
        matches!(
            RestoreTargetAssetPreflightUsecase::new().execute(
                RestoreTargetAssetPreflightInput::new(workspace.as_str(), state),
                &LocalAssetAvailabilityResolver::new(self.app_data_root.clone()),
            ),
            Ok(RestoreTargetAssetPreflightOutcome::Available)
        )
    }

    fn repair_claimed_restore(
        &mut self,
        candidate: &LocalClaimedRestoreCandidate,
    ) -> Result<(), LocalRestoreProjectionRecoveryError> {
        let current = self
            .pointer
            .load_current_version(candidate.workspace_id(), candidate.document_id())
            .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
        let Some(prepared) = self
            .versions
            .load_prepared(candidate.workspace_id(), candidate.operation_id())
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?
        else {
            return Ok(());
        };
        let record = prepared.record().clone();
        if record.document_id() != candidate.document_id() {
            return Err(LocalRestoreProjectionRecoveryError::CorruptedData);
        }
        let revision = record
            .entry()
            .revision_number()
            .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
        if current.as_ref() != Some(record.version_id())
            && current.as_ref() != Some(candidate.previous_version_id())
        {
            return Ok(());
        }
        if current.as_ref() == Some(record.version_id()) {
            let published = self
                .versions
                .publish_prepared(candidate.workspace_id(), candidate.operation_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
            if published.version_id() != record.version_id()
                || published.revision_number() != revision
            {
                return Err(LocalRestoreProjectionRecoveryError::CorruptedData);
            }
        } else {
            let committed = self
                .versions
                .get_committed_version_record(
                    candidate.workspace_id(),
                    candidate.document_id(),
                    record.version_id(),
                )
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
            if committed.as_ref() != Some(&record) {
                return Ok(());
            }
        }
        self.journal
            .record_restore_recovery_required(
                candidate.operation_id(),
                DocumentRevisionCommitResult::new(record.version_id().clone(), revision),
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)
    }

    fn repair_pending_restore(
        &mut self,
        candidate: &LocalRecoverableRestoreCandidate,
    ) -> Result<Option<RecoveredRestoreProjection>, LocalRestoreProjectionRecoveryError> {
        let current = self
            .pointer
            .load_current_version(candidate.workspace_id(), candidate.document_id())
            .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
        if current.as_ref() != Some(candidate.version_id())
            && current.as_ref() != Some(candidate.previous_version_id())
        {
            return Ok(None);
        }
        let failed = self
            .versions
            .get_committed_version_record(
                candidate.workspace_id(),
                candidate.document_id(),
                candidate.version_id(),
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?
            .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
        if failed.entry().revision_number() != Some(candidate.revision_number()) {
            return Err(LocalRestoreProjectionRecoveryError::CorruptedData);
        }
        let previous = self
            .versions
            .get_committed_version_record(
                candidate.workspace_id(),
                candidate.document_id(),
                candidate.previous_version_id(),
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?
            .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
        let previous_revision = previous
            .entry()
            .revision_number()
            .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
        let mut references = match previous.snapshot().attachment_state().references() {
            Some(references) => references.to_vec(),
            None => self
                .attachment_preimages
                .load_references(
                    candidate.operation_id(),
                    candidate.workspace_id(),
                    candidate.document_id(),
                    candidate.previous_version_id(),
                )
                .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?
                .ok_or(LocalRestoreProjectionRecoveryError::RecoveryRequired)?,
        };
        references.sort_by(|left, right| left.asset_id().as_str().cmp(right.asset_id().as_str()));
        let current_document = self
            .documents
            .get_current_by_id(candidate.workspace_id(), candidate.document_id())
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?
            .ok_or(LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        if current.as_ref() == Some(candidate.previous_version_id()) {
            let associations = self
                .attachments
                .current_associations(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
            if current_document.body() != previous.snapshot().body()
                || current_document.metadata().title()
                    != &DocumentTitle::from_markdown_body(previous.snapshot().body())
                || associations.len() != references.len()
                || associations
                    .iter()
                    .zip(&references)
                    .any(|(association, reference)| {
                        association.asset_id() != reference.asset_id()
                            || association.label() != reference.label()
                    })
            {
                return Err(LocalRestoreProjectionRecoveryError::RecoveryRequired);
            }
            return Ok(Some(RecoveredRestoreProjection {
                workspace_id: candidate.workspace_id().clone(),
                document_id: candidate.document_id().clone(),
                version_id: candidate.previous_version_id().clone(),
            }));
        }
        let path = current_document.path().as_str().to_string();
        let request = CurrentDocumentAttachmentProjectionRequest::new(
            candidate.workspace_id().clone(),
            candidate.document_id().clone(),
            previous_revision,
            references,
        )
        .map_err(|_| LocalRestoreProjectionRecoveryError::CorruptedData)?;
        self.attachments
            .restore_known_version_after_failed_revision(&request, candidate.revision_number())
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        let mut writer = PreviousRestoreProjectionWriter {
            inner: &mut self.projection,
            failed_version: candidate.version_id(),
            failed_revision: candidate.revision_number(),
        };
        ProjectCurrentDocumentRevisionUsecase::new()
            .execute(
                ProjectCurrentDocumentRevisionInput::new(
                    candidate.workspace_id().as_str(),
                    &path,
                    previous.clone(),
                ),
                &mut writer,
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        let attachment_readback = self
            .attachments
            .replace_current_document_attachments(request)
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        if attachment_readback != CurrentDocumentAttachmentProjectionOutcome::AlreadyCurrent {
            return Err(LocalRestoreProjectionRecoveryError::RecoveryRequired);
        }
        self.pointer
            .compare_and_set_current_version(
                candidate.workspace_id(),
                candidate.document_id(),
                Some(candidate.version_id()),
                candidate.previous_version_id().clone(),
            )
            .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?;
        Ok(Some(RecoveredRestoreProjection {
            workspace_id: candidate.workspace_id().clone(),
            document_id: candidate.document_id().clone(),
            version_id: candidate.previous_version_id().clone(),
        }))
    }
}

struct PreviousRestoreProjectionWriter<'a> {
    inner: &'a mut LocalCurrentDocumentRevisionProjectionWriter,
    failed_version: &'a VersionId,
    failed_revision: cabinet_domain::version::DocumentRevisionNumber,
}

impl CurrentDocumentRevisionProjectionWriter for PreviousRestoreProjectionWriter<'_> {
    fn write_current_projection(
        &mut self,
        workspace_id: &WorkspaceId,
        projection: CurrentDocumentRevisionProjection,
    ) -> Result<CurrentDocumentRevisionProjectionOutcome, CurrentDocumentRevisionProjectionError>
    {
        self.inner.restore_previous_after_failed_revision(
            workspace_id,
            self.failed_version,
            self.failed_revision,
            projection,
        )
    }
}

const fn map_scan_error(
    error: LocalRestoreCandidateScanError,
) -> LocalRestoreProjectionRecoveryError {
    match error {
        LocalRestoreCandidateScanError::InvalidLimit => {
            LocalRestoreProjectionRecoveryError::InvalidPolicy
        }
        LocalRestoreCandidateScanError::StorageUnavailable => {
            LocalRestoreProjectionRecoveryError::StorageUnavailable
        }
        LocalRestoreCandidateScanError::CorruptedJournal => {
            LocalRestoreProjectionRecoveryError::CorruptedData
        }
    }
}
