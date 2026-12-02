//! Imported attachments reuse the outer workspace/document guards through canonical
//! append/projection instead of nesting lock acquisition. Unguarded construction remains
//! available for standalone adapter callers; production import composition supplies guards
//! and a complete legacy baseline before publication.
use cabinet_domain::asset::{AssetAssociation, AssetReference};
use cabinet_domain::attachment_snapshot_mutation::AttachmentSnapshotDelta;
use cabinet_domain::workspace::WorkspaceId;
use cabinet_ports::imported_asset_document_link::{
    ImportedAssetDocumentLinkError, ImportedAssetDocumentLinkOutcome, ImportedAssetDocumentLinkPort,
};
use cabinet_usecases::mutate_document_attachments::{
    MutateDocumentAttachmentsError, MutateDocumentAttachmentsInput,
    MutateDocumentAttachmentsOutcomeKind,
};

use crate::local_document_mutation_lock::LocalDocumentMutationGuard;
use crate::local_mutate_document_attachments_runtime::LocalMutateDocumentAttachmentsRuntime;
use cabinet_usecases::workspace_asset_mutation_guard::WorkspaceAssetMutationGuard;

pub struct LocalImportedAssetDocumentRevisionLinker<'a> {
    runtime: LocalMutateDocumentAttachmentsRuntime,
    operation_id: String,
    expected_current_version: String,
    author: String,
    summary: String,
    guards: Option<(
        &'a LocalDocumentMutationGuard,
        &'a WorkspaceAssetMutationGuard<'a>,
    )>,
    legacy_baseline: Option<Vec<AssetReference>>,
}

impl<'a> LocalImportedAssetDocumentRevisionLinker<'a> {
    pub fn new(
        runtime: LocalMutateDocumentAttachmentsRuntime,
        operation_id: &str,
        expected_current_version: &str,
        author: &str,
        summary: &str,
    ) -> Self {
        Self {
            runtime,
            operation_id: operation_id.to_string(),
            expected_current_version: expected_current_version.to_string(),
            author: author.to_string(),
            summary: summary.to_string(),
            guards: None,
            legacy_baseline: None,
        }
    }

    /// Borrows the outer import authority instead of reacquiring either lock. The caller
    /// must authorize complete old/new targets before object/metadata publication, and
    /// supply the complete exact-version legacy baseline read under these guards.
    /// Runtime execution validates the document guard's root/workspace/document identity.
    pub fn with_guards(
        mut self,
        document: &'a LocalDocumentMutationGuard,
        workspace: &'a WorkspaceAssetMutationGuard<'a>,
        complete_baseline: Vec<AssetReference>,
    ) -> Self {
        self.guards = Some((document, workspace));
        self.legacy_baseline = Some(complete_baseline);
        self
    }
}

impl ImportedAssetDocumentLinkPort for LocalImportedAssetDocumentRevisionLinker<'_> {
    fn link_imported_asset(
        &mut self,
        workspace: &WorkspaceId,
        association: AssetAssociation,
    ) -> Result<ImportedAssetDocumentLinkOutcome, ImportedAssetDocumentLinkError> {
        let mut input = MutateDocumentAttachmentsInput::link(
            &self.operation_id,
            workspace.as_str(),
            association.document_id().as_str(),
            &self.expected_current_version,
            association.asset_id().as_str(),
            association.label(),
            &self.author,
            &self.summary,
        );
        if let Some(baseline) = &self.legacy_baseline {
            input = input.with_legacy_attachment_baseline(baseline.clone());
        }
        let output = match self.guards {
            Some((document_guard, workspace_guard)) => {
                if workspace_guard.workspace_id() != workspace {
                    return Err(ImportedAssetDocumentLinkError::InvalidInput);
                }
                self.runtime.execute_with_guard(input, document_guard)
            }
            None => self.runtime.execute(input),
        }
        .map_err(map_mutation_error)?;
        match (output.kind(), output.delta()) {
            (MutateDocumentAttachmentsOutcomeKind::Fresh, AttachmentSnapshotDelta::Linked)
            | (MutateDocumentAttachmentsOutcomeKind::Fresh, AttachmentSnapshotDelta::Relabeled) => {
                Ok(ImportedAssetDocumentLinkOutcome::Linked)
            }
            // A fresh revision can resolve legacy metadata without adding a relation.
            (MutateDocumentAttachmentsOutcomeKind::Fresh, AttachmentSnapshotDelta::Unchanged)
            | (MutateDocumentAttachmentsOutcomeKind::Replayed, _)
            | (
                MutateDocumentAttachmentsOutcomeKind::NoChange,
                AttachmentSnapshotDelta::Unchanged,
            ) => Ok(ImportedAssetDocumentLinkOutcome::AlreadyLinked),
            _ => Err(ImportedAssetDocumentLinkError::CorruptedRecord),
        }
    }
}

const fn map_mutation_error(
    error: MutateDocumentAttachmentsError,
) -> ImportedAssetDocumentLinkError {
    match error {
        MutateDocumentAttachmentsError::InvalidInput => {
            ImportedAssetDocumentLinkError::InvalidInput
        }
        MutateDocumentAttachmentsError::NotFound => ImportedAssetDocumentLinkError::NotFound,
        MutateDocumentAttachmentsError::LegacyBaselineRequired => {
            ImportedAssetDocumentLinkError::LegacyBaselineRequired
        }
        MutateDocumentAttachmentsError::CorruptedData => {
            ImportedAssetDocumentLinkError::CorruptedRecord
        }
        MutateDocumentAttachmentsError::OperationConflict => {
            ImportedAssetDocumentLinkError::OperationConflict
        }
        MutateDocumentAttachmentsError::CommitConflict => {
            ImportedAssetDocumentLinkError::CurrentConflict
        }
        MutateDocumentAttachmentsError::RecoveryRequired => {
            ImportedAssetDocumentLinkError::RecoveryRequired
        }
        MutateDocumentAttachmentsError::StorageUnavailable
        | MutateDocumentAttachmentsError::FingerprintUnavailable
        | MutateDocumentAttachmentsError::MetadataUnavailable
        | MutateDocumentAttachmentsError::JournalUnavailable
        | MutateDocumentAttachmentsError::CommitUnavailable => {
            ImportedAssetDocumentLinkError::StorageUnavailable
        }
    }
}
