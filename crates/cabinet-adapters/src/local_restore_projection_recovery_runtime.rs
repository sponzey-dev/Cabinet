use std::path::PathBuf;

use cabinet_domain::document::{DocumentBodyPolicy, DocumentId, DocumentTitle};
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
use cabinet_ports::document_revision_commit::DocumentRevisionCommitResult;
use cabinet_ports::version_preparation::VersionPreparationPort;
use cabinet_ports::version_publication::VersionPublicationPort;
use cabinet_usecases::project_current_document_attachments::{
    ProjectCurrentDocumentAttachmentsInput, ProjectCurrentDocumentAttachmentsUsecase,
};
use cabinet_usecases::project_current_document_revision::{
    ProjectCurrentDocumentRevisionInput, ProjectCurrentDocumentRevisionUsecase,
};
use sha2::{Digest, Sha256};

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocalRestoreProjectionRecoveryError {
    InvalidPolicy,
    StorageUnavailable,
    CorruptedData,
    RecoveryRequired,
}

pub struct LocalRestoreProjectionRecoveryRuntime {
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

    pub fn recover(
        &mut self,
        limit: usize,
    ) -> Result<LocalRestoreProjectionRecoveryOutput, LocalRestoreProjectionRecoveryError> {
        for candidate in self
            .journal
            .list_claimed_restore_candidates(limit)
            .map_err(map_scan_error)?
        {
            let _guard = self
                .mutation_lock
                .acquire(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
            self.repair_claimed_restore(&candidate)?;
        }
        let mut repaired_previous = Vec::new();
        for candidate in self
            .journal
            .list_recoverable_restore_candidates(limit)
            .map_err(map_scan_error)?
        {
            let _guard = self
                .mutation_lock
                .acquire(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
            if let Some(repaired) = self.repair_pending_restore(&candidate)? {
                repaired_previous.push(repaired);
            }
        }
        let candidates = self
            .journal
            .list_committed_restore_candidates(limit)
            .map_err(map_scan_error)?;
        let mut recovered = Vec::new();
        let mut skipped_stale_count = 0;
        for candidate in candidates {
            let _guard = self
                .mutation_lock
                .acquire(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
            let current = self
                .pointer
                .load_current_version(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?;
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
                .map_err(|_| LocalRestoreProjectionRecoveryError::StorageUnavailable)?
                .ok_or(LocalRestoreProjectionRecoveryError::CorruptedData)?;
            let path = self
                .documents
                .get_current_by_id(candidate.workspace_id(), candidate.document_id())
                .map_err(|_| LocalRestoreProjectionRecoveryError::RecoveryRequired)?
                .map(|document| document.path().as_str().to_string())
                .unwrap_or_else(|| hidden_document_path(candidate.document_id()));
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
            recovered.push(RecoveredRestoreProjection {
                workspace_id: candidate.workspace_id().clone(),
                document_id: candidate.document_id().clone(),
                version_id: candidate.version_id().clone(),
            });
        }
        Ok(LocalRestoreProjectionRecoveryOutput {
            recovered,
            repaired_previous,
            skipped_stale_count,
        })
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

fn hidden_document_path(document_id: &DocumentId) -> String {
    let digest = Sha256::digest(document_id.as_str().as_bytes());
    format!("notes/{digest:x}.md")
}
