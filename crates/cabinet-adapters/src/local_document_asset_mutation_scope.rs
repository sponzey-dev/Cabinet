//! Current document writers authorize a complete physical/canonical scope under Root→Doc.
//! Unknown canonical metadata preserves the complete physical baseline, never a paged zero.

use std::path::Path;

use cabinet_domain::{asset::AssetId, document::DocumentId, workspace::WorkspaceId};
use cabinet_ports::asset_original_deletion_operation_repository::AssetOriginalDeletionOperationRepository;
use cabinet_ports::committed_version_record_reader::CommittedVersionRecordReader;
use cabinet_ports::current_document_version::CurrentDocumentVersionPointerPort;
use cabinet_usecases::workspace_asset_mutation_guard::{
    WorkspaceAssetMutationGuard, WorkspaceAssetMutationScope,
};

use crate::durable_asset_association_catalog::DurableAssetAssociationCatalog;
use crate::durable_asset_original_deletion_operation_repository::DurableAssetOriginalDeletionOperationRepository;
use crate::local_create_document_revision_runtime::{
    LOCAL_DOCUMENT_POINTER_ROOT, LOCAL_DOCUMENT_VERSION_ROOT,
};
use crate::local_current_document_attachment_projection::MAX_DOCUMENT_ATTACHMENTS;
use crate::local_current_document_attachment_projection::{
    LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE,
    LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT, decode_ready_current_references,
};
use crate::local_current_document_version_pointer::LocalCurrentDocumentVersionPointer;
use crate::local_reference_snapshot_io::{read_bounded_text, validate_directories};
use crate::local_version_store::LocalVersionStore;
use cabinet_ports::current_asset_reference_reader::CurrentAssetReferenceReaderError;
use cabinet_ports::version_store::VersionRecord;

/// Verifies canonical Known references against an exact Ready marker and complete physical
/// catalog under the caller's still-live leases. Unknown is explicitly legacy-preserved;
/// this does not promote it or certify it as a Ready/zero-reference document.
pub(crate) fn verify_ready_document_assets(
    root: &Path,
    workspace: &WorkspaceId,
    document: &DocumentId,
    record: &VersionRecord,
) -> Result<(), ()> {
    let Some(references) = record.snapshot().attachment_state().references() else {
        return Ok(());
    };
    let segment = |value: &str| {
        value
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let marker = root
        .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_ROOT)
        .join(segment(workspace.as_str()))
        .join(segment(document.as_str()))
        .join(LOCAL_CURRENT_DOCUMENT_ATTACHMENT_PROJECTION_MARKER_FILE);
    validate_directories(root, marker.parent().ok_or(())?).map_err(|_| ())?;
    let text = read_bounded_text(
        &marker,
        1_048_576,
        CurrentAssetReferenceReaderError::ProjectionNotReady,
    )
    .map_err(|_| ())?;
    let ready = decode_ready_current_references(&text, record.entry().revision_number().ok_or(())?)
        .map_err(|_| ())?;
    if ready != references {
        return Err(());
    }
    let physical = DurableAssetAssociationCatalog::new(root.to_path_buf())
        .list_workspace_associations_complete(workspace, 50_000)
        .map_err(|_| ())?
        .into_iter()
        .filter(|association| association.document_id() == document)
        .collect::<Vec<_>>();
    if physical.len() != references.len()
        || physical.iter().any(|association| {
            !references.iter().any(|reference| {
                reference.asset_id() == association.asset_id()
                    && reference.label() == association.label()
            })
        })
    {
        return Err(());
    }
    Ok(())
}

/// Caller retains same-root Root→Doc guards through subsequent effects and readback.
/// Includes complete physical relations, canonical current refs and command-specific old/new
/// refs; any unreadable or incomplete source rejects effects. No current mutation occurs here.
pub(crate) fn authorize_document_asset_scope(
    root: &Path,
    workspace: &WorkspaceId,
    document: &DocumentId,
    guard: &WorkspaceAssetMutationGuard<'_>,
    additional: &[AssetId],
) -> Result<(), ()> {
    authorize_document_asset_scope_with_reservations(
        root,
        workspace,
        document,
        guard,
        additional,
        &DurableAssetOriginalDeletionOperationRepository::new(root.to_path_buf()),
    )
}

/// Same complete scope checks with the caller's explicit reservation boundary.
/// Maintenance callers must supply their validated retained journal snapshot.
pub(crate) fn authorize_document_asset_scope_with_reservations(
    root: &Path,
    workspace: &WorkspaceId,
    document: &DocumentId,
    guard: &WorkspaceAssetMutationGuard<'_>,
    additional: &[AssetId],
    reservations: &impl AssetOriginalDeletionOperationRepository,
) -> Result<(), ()> {
    if additional.len() > MAX_DOCUMENT_ATTACHMENTS {
        return Err(());
    }
    let mut targets = DurableAssetAssociationCatalog::new(root.to_path_buf())
        .list_workspace_associations_complete(workspace, 50_000)
        .map_err(|_| ())?
        .into_iter()
        .filter(|association| association.document_id() == document)
        .map(|association| association.asset_id().clone())
        .collect::<Vec<_>>();
    if targets.len() > MAX_DOCUMENT_ATTACHMENTS {
        return Err(());
    }
    let current = LocalCurrentDocumentVersionPointer::new(root.join(LOCAL_DOCUMENT_POINTER_ROOT))
        .load_current_version(workspace, document)
        .map_err(|_| ())?;
    if let Some(version) = current {
        let record = LocalVersionStore::new(root.join(LOCAL_DOCUMENT_VERSION_ROOT))
            .get_committed_version_record(workspace, document, &version)
            .map_err(|_| ())?
            .ok_or(())?;
        if let Some(references) = record.snapshot().attachment_state().references() {
            targets.extend(
                references
                    .iter()
                    .map(|reference| reference.asset_id().clone()),
            );
        }
    }
    targets.extend_from_slice(additional);
    targets.sort_by(|left, right| left.as_str().cmp(right.as_str()));
    targets.dedup();
    guard
        .authorize_scope(WorkspaceAssetMutationScope::Targets(&targets), reservations)
        .map_err(|_| ())
}
